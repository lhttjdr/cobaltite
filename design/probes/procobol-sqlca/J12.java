import java.sql.*;
/** As m12.py, with the JDBC driver: a scrollable cursor (TYPE_SCROLL_INSENSITIVE) FOR UPDATE, with the fetch size of the driver and with 1. */
public class J12 {
  static Connection c;
  static String after(String q,int size,int before,String ends){
    StringBuilder b=new StringBuilder();
    try(PreparedStatement s=c.prepareStatement(q,ResultSet.TYPE_SCROLL_INSENSITIVE,ResultSet.CONCUR_READ_ONLY);Statement e=c.createStatement()){
      if(size>0)s.setFetchSize(size);
      ResultSet r=s.executeQuery();
      b.append("type ").append(r.getType()).append(' ');
      for(int i=0;i<before;i++)b.append(fetch(r,"NEXT"));
      b.append('<').append(ends).append("> ");
      if(ends.equals("COMMIT"))c.commit();else if(ends.equals("ROLLBACK"))c.rollback();else if(!ends.isEmpty())e.execute(ends);
      for(String w:new String[]{"NEXT","NEXT","FIRST","PRIOR","LAST"})b.append(fetch(r,w));
    }catch(SQLException e){return b+"execute "+e.getErrorCode()+" "+e.getMessage();}
    return b.toString();
  }
  static String fetch(ResultSet r,String w){try{return w+" "+((switch(w){case "NEXT"->r.next();case "FIRST"->r.first();case "LAST"->r.last();default->r.previous();})?r.getInt(1)+" | ":"none | ");}catch(SQLException e){return w+" ORA-"+e.getErrorCode()+" | ";}}
  public static void main(String[] a)throws Exception{
    c=DriverManager.getConnection("jdbc:oracle:thin:@//localhost:1521/FREEPDB1","T0911","T0911");c.setAutoCommit(false);
    try(Statement s=c.createStatement()){s.execute("CREATE TABLE N12 (K NUMBER)");s.execute("INSERT INTO N12 SELECT LEVEL FROM DUAL CONNECT BY LEVEL < 7");}
    c.commit();
    for(String more:new String[]{" FOR UPDATE",""})for(int size:new int[]{0,1})for(String ends:new String[]{"","COMMIT","ROLLBACK","BEGIN COMMIT; END;"})for(int before:new int[]{0,1,2}){
      System.out.println((more.isEmpty()?"no FOR UPDATE":"FOR UPDATE")+", fetch size "+size+" : "+after("SELECT K FROM N12 ORDER BY K"+more,size,before,ends));c.rollback();
    }
    try(Statement s=c.createStatement()){s.execute("DROP TABLE N12 PURGE");}
  }
}
